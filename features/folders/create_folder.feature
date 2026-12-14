Feature: Create a folder
  People allowed to write in a project organize its features in folders. Members of the project
  write when they may administrate it or write in it. Members of its organization who are not
  part of the project write when they may administrate the organization. Those who may create
  projects or write in its projects write in its public and internal projects, but not in its
  private ones. Two folders of the same parent cannot have the same name.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
      | Dave     |
      | Erin     |
    And Alice created the organization "Acme"
    And Alice created the public project "Rocket" in the organization "Acme"
    And Bob is a member of the project "Rocket" with the permission write
    And Charlie is a member of the project "Rocket" with the permissions read and pull
    And Dave is a member of the organization "Acme" with the permission project write
    And Erin is a member of the organization "Acme" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And Alice created the private project "Launchpad" in the organization "Acme"

  Scenario: A member allowed to write creates a folder
    Given I am signed in as Bob
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | User Accounts  |
    Then the answer contains:
      | name | User Accounts |
      | slug | user-accounts |

  Scenario: The folder appears in its parent
    Given I am signed in as Bob
    When I want to create a folder with:
      | parent folder | Specs   |
      | name          | Billing |
    And I want to show the folder with:
      | folder | Specs |
    Then the answer contains:
      | sub folders | Billing |

  Scenario: A member of the organization allowed to write in its projects creates a folder
    Given I am signed in as Dave
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | Billing        |
    Then it succeeds

  Scenario: Members who may only read cannot create folders
    Given I am signed in as Charlie
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | Billing        |
    Then it fails because I am not allowed to write in the project

  Scenario: Members of the organization who may only read cannot create folders
    Given I am signed in as Erin
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | Billing        |
    Then it fails because I am not allowed to write in the project

  Scenario: The parent already has a folder with this name
    Given I am signed in as Bob
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | Specs          |
    Then it fails because the folder already exists

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Bob
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | User Accounts  |
    Then it fails because the project is archived

  Scenario: Administrators of the organization write in its projects, even when they only read them as members
    Given Charlie is a member of the organization "Acme" with the permission admin
    And I am signed in as Charlie
    When I want to create a folder with:
      | parent folder | root of Rocket |
      | name          | Billing        |
    Then it succeeds

  Scenario: Members of the organization allowed to write in its projects cannot write in its private projects
    Given I am signed in as Dave
    When I want to create a folder with:
      | parent folder | root of Launchpad |
      | name          | Billing           |
    Then it fails because I am not allowed to write in the project
