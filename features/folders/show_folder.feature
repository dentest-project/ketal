Feature: Show a folder
  People allowed to read a project see each of its folders, with the folders above it,
  its sub-folders and its features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the folder "Billing"
    And "Specs" contains the folder "Accounts"
    And "Specs" contains the feature "Sign up"
    And "Specs" contains the feature "Log in"

  Scenario: A member sees the folder
    Given I am signed in as Alice
    When I want to show the folder with:
      | folder | Specs |
    Then the answer contains:
      | name             | Specs             |
      | parent           | /                 |
      | project          | Rocket            |
      | sub folders      | Accounts, Billing |
      | features         | Log in, Sign up   |
      | features' status | draft, draft      |

  Scenario: The folders above are shown up to the root folder
    Given I am signed in as Alice
    When I want to show the folder with:
      | folder | Billing |
    Then the answer contains:
      | parent          | Specs |
      | parent's parent | /     |

  Scenario: People not allowed to read the project cannot see its folders
    Given I am signed in as Bob
    When I want to show the folder with:
      | folder | Specs |
    Then it fails because I am not allowed to read the project

  Scenario: Someone who is not signed in sees a folder of a public project
    Given Alice created the public project "Open Rocket"
    And "root of Open Rocket" contains the folder "Docs"
    And I am not signed in
    When I want to show the folder with:
      | folder | Docs |
    Then the answer contains:
      | project | Open Rocket |

  Scenario: Someone who is not signed in cannot see a folder of a private project
    Given I am not signed in
    When I want to show the folder with:
      | folder | Specs |
    Then it fails because I am not allowed to read the project

  Scenario: The folder tells whether its project is archived
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to show the folder with:
      | folder | Specs |
    Then the answer contains:
      | project            | Rocket |
      | project's archived | yes    |
