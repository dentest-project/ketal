Feature: Create a project
  Signed in people create personal projects, or projects within an organization when they may
  create projects in it. The creator administrates the project, which starts with its root folder.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
      | Dave     |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme" with the permission project create
    And Charlie is a member of the organization "Acme" with the permission project write
    And Alice created the private project "Rocket" in the organization "Acme"

  Scenario: Creating a personal project
    Given I am signed in as Dave
    When I want to create a project with:
      | title      | My Side Project |
      | visibility | public          |
    Then the answer contains:
      | title        | My Side Project |
      | slug         | my-side-project |
      | visibility   | public          |
      | organization | nothing         |
      | root folder  | /               |
      | permissions  | admin           |

  Scenario: Creating a project with its description
    Given I am signed in as Dave
    When I want to create a project with:
      | title       | My Side Project                 |
      | visibility  | public                          |
      | description | What I build during my weekends |
    Then the answer contains:
      | title       | My Side Project                 |
      | description | What I build during my weekends |

  Scenario: A member allowed to create projects creates one in the organization
    Given I am signed in as Bob
    When I want to create a project with:
      | title        | Launchpad |
      | visibility   | internal  |
      | organization | Acme      |
    Then the answer contains:
      | title        | Launchpad |
      | organization | Acme      |
      | permissions  | admin     |

  Scenario: An administrator of the organization creates a project in it
    Given I am signed in as Alice
    When I want to create a project with:
      | title        | Launchpad |
      | visibility   | private   |
      | organization | Acme      |
    Then it succeeds

  Scenario: Members who may only write cannot create projects in the organization
    Given I am signed in as Charlie
    When I want to create a project with:
      | title        | Launchpad |
      | visibility   | private   |
      | organization | Acme      |
    Then it fails because I am not allowed to create projects in the organization

  Scenario: People outside of the organization cannot create projects in it
    Given I am signed in as Dave
    When I want to create a project with:
      | title        | Launchpad |
      | visibility   | private   |
      | organization | Acme      |
    Then it fails because I am not allowed to create projects in the organization

  Scenario: The organization already has a project with this slug
    Given I am signed in as Alice
    When I want to create a project with:
      | title        | Rocket  |
      | visibility   | private |
      | organization | Acme    |
    Then it fails because the project already exists

  Scenario: The same title can be used outside of the organization
    Given I am signed in as Dave
    When I want to create a project with:
      | title      | Rocket  |
      | visibility | private |
    Then it succeeds

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to create a project with:
      | title      | Rocket  |
      | visibility | private |
    Then I am denied access

  Scenario: Projects cannot be created in an archived organization
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to create a project with:
      | title        | Launchpad |
      | visibility   | private   |
      | organization | Acme      |
    Then it fails because the organization is archived
