Feature: Show a project
  Signed in people see a project from its slug, and the slug of its organization if it has one,
  when they are allowed to read it: public projects for everybody, internal projects for the
  members of the organization or of the project, private projects for the members of the project
  and the administrators of the organization.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme"
    And Alice created the public project "Public Roadmap" in the organization "Acme"
    And Alice created the internal project "Handbook" in the organization "Acme"
    And Alice created the private project "Secret Plan" in the organization "Acme"
    And Alice created the private project "Pet Project"
    And Charlie is a member of the project "Secret Plan" with the permissions read

  Scenario: A member of the project sees it with their permissions
    Given I am signed in as Alice
    When I want to show the project with:
      | project slug      | handbook |
      | organization slug | acme     |
    Then the answer contains:
      | title        | Handbook |
      | visibility   | internal |
      | organization | Acme     |
      | root folder  | /        |
      | member       | yes      |
      | permissions  | admin    |

  Scenario: Anybody reads a public project
    Given I am signed in as Charlie
    When I want to show the project with:
      | project slug      | public-roadmap |
      | organization slug | acme           |
    Then the answer contains:
      | title       | Public Roadmap |
      | permissions | nothing        |

  Scenario: Members of the organization read its internal projects
    Given I am signed in as Bob
    When I want to show the project with:
      | project slug      | handbook |
      | organization slug | acme     |
    Then it succeeds

  Scenario: People outside of the organization cannot read its internal projects
    Given I am signed in as Charlie
    When I want to show the project with:
      | project slug      | handbook |
      | organization slug | acme     |
    Then it fails because I am not allowed to read the project

  Scenario: Members of the organization cannot read private projects they are not part of
    Given I am signed in as Bob
    When I want to show the project with:
      | project slug      | secret-plan |
      | organization slug | acme        |
    Then it fails because I am not allowed to read the project

  Scenario: Members of a private project read it
    Given I am signed in as Charlie
    When I want to show the project with:
      | project slug      | secret-plan |
      | organization slug | acme        |
    Then the answer contains:
      | permissions | read |

  Scenario: A personal project is found without organization
    Given I am signed in as Alice
    When I want to show the project with:
      | project slug | pet-project |
    Then the answer contains:
      | title        | Pet Project |
      | organization | nothing     |

  Scenario: Projects of organizations are not found without their organization
    Given I am signed in as Alice
    When I want to show the project with:
      | project slug | handbook |
    Then it fails because the project does not exist

  Scenario: Someone who is not signed in reads a public project
    Given I am not signed in
    When I want to show the project with:
      | project slug      | public-roadmap |
      | organization slug | acme           |
    Then the answer contains:
      | title       | Public Roadmap |
      | permissions | nothing        |

  Scenario: Someone who is not signed in cannot read an internal project
    Given I am not signed in
    When I want to show the project with:
      | project slug      | handbook |
      | organization slug | acme     |
    Then it fails because I am not allowed to read the project

  Scenario: Administrators of the organization read its private projects and administrate them
    Given Dave is registered
    And Dave is a member of the organization "Acme" with the permission admin
    And I am signed in as Dave
    When I want to show the project with:
      | project slug      | secret-plan |
      | organization slug | acme        |
    Then the answer contains:
      | title       | Secret Plan |
      | permissions | admin       |
      | member      | no          |
